//! Actual cross-application calls. Binding borrows end before the child await;
//! semantic results and the current caller's facet permissions stay separate.
use super::super::retained_candidate::RetainedObligation;
use super::super::retained_expression_plan::ExpressionKind;
use super::super::retained_support::{SupportOutcome, SupportPreparation, SupportResult};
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
    index: usize,
) -> Output {
    let observed = RefCell::new(None);
    let output = run_inner(
        context,
        key,
        host.clone(),
        jobs,
        job,
        owner,
        expression,
        index,
        &observed,
    )
    .await;
    if let Some(prepared) = observed.into_inner() {
        let event = prepared.source_frame.expect("observed actual source frame");
        let mut session = host.borrow_mut();
        // Selection already completed on the ordinary path. Project its actual
        // retained bindings for publication without using new permissions.
        if let Some((selected, environment)) = session.published_application(prepared.application) {
            if let Ok((context, _)) = session.retained_context_use(
                prepared.application,
                selected,
                environment,
                prepared.context,
                prepared.source,
                prepared.scope,
                0,
            ) {
                session
                    .report_events
                    .selected_bindings(event, context.environment);
            }
        }
        if let Output::Value(value) = &output {
            if let Some(error) = &value.failure {
                session.report_events.finish(event, Err(error.code));
            } else if let Some(value) = &value.value {
                // This is the actual completed native value, not a Boolean
                // inferred from the selected declaration or application shape.
                let result = session
                    .intern_constant(value.clone(), prepared.source, prepared.scope, 0)
                    .map_err(|error| error.code);
                session.report_events.finish(event, result);
            } else {
                session.report_events.finish_pending(event);
            }
        }
        // CallTask's result is ValueUse, not ArgumentUse. It therefore records
        // no result-use association that the native producer did not create.
    }
    output
}

async fn run_inner<'run, 'a: 'run>(
    context: TaskContext<'run, Key, Output>,
    key: Key,
    host: Rc<RefCell<&'run mut Session<'a>>>,
    jobs: Jobs<'a>,
    job: Rc<Job<'a>>,
    owner: EvaluationOwner,
    expression: ExprId,
    index: usize,
    observed: &RefCell<Option<super::super::retained_support::PreparedSupport<'a>>>,
) -> Output {
    let expression_plan = host.borrow().retained_expression_plans.shared(expression);
    let (call, probe) = match &expression_plan.kind {
        ExpressionKind::Concept(call) => (call.clone(), false),
        ExpressionKind::Support(call) => (call.clone(), true),
        ExpressionKind::Scalar { calls } => (calls[index].clone(), false),
        _ => unreachable!(),
    };
    let frame = job.evaluations.borrow()[&owner].clone();
    if call.formal {
        return member_task::formal_call(
            &context,
            key,
            &host,
            &jobs,
            &job,
            &frame,
            &call,
            expression_plan.scope,
        )
        .await;
    }
    let concept = host.borrow().core.symbol(call.primary).kind() == Kind::Concept;
    if concept {
        host.borrow_mut().store.counters.retained_concept_requests += 1;
    }
    // Bracket application is the authored concept demand site. Keep operand
    // formation origins separate from this application/requirement anchor.
    // A member call `F[args].Name` is demanded at its bracket, as legacy
    // member reads report the application's failures there.
    let call_at = {
        let session = host.borrow();
        crate::declarations::references::spine(session.core.grammar(), call.source)
            .ok()
            .flatten()
            .and_then(|reference| {
                reference.steps.iter().rev().find_map(|step| match step {
                    crate::declarations::references::Step::Bracket { at, .. } => Some(*at),
                    _ => None,
                })
            })
            .unwrap_or(call.source)
    };
    let signature = super::support_task::request_signature(
        &context,
        key,
        &host,
        call.primary,
        frame.environment,
    )
    .await
    .map_err(|error| {
        super::support_task::reanchor(
            &host.borrow(),
            error,
            job.plan.at,
            call_at,
            expression_plan.scope,
        )
    });
    if probe {
        host.borrow_mut().store.counters.retained_supports += 1;
    }
    // M4: the binder runs a step at a time inside the graph; value arguments
    // and required value defaults are graph requests before their step.
    let caller = super::argument_task::Caller {
        context: frame.context,
        environment: frame.environment,
        seed: frame.seed,
    };
    let prepared = match super::argument_task::prepare(
        &context,
        key,
        &host,
        &job,
        caller,
        call.primary,
        signature,
        &call.arguments,
        call_at,
        expression_plan.scope,
        probe,
    )
    .await
    {
        super::argument_task::Prepared::Probe(result) => {
            let mut session = host.borrow_mut();
            match result {
                Ok(SupportPreparation::Child(prepared)) => prepared,
                Ok(SupportPreparation::Complete(result)) => {
                    return support_result(&mut session, &frame, result, None);
                }
                Err(error) => return failure(&session, error, true),
            }
        }
        super::argument_task::Prepared::Call(result) => match result {
            Ok(prepared) => prepared,
            // Ordinary concept consumption has the established hard boundary;
            // only supports introduces a new rejection permission.
            Err(error) => return failure(&host.borrow(), error.diagnostic, true),
        },
    };
    if prepared.source_frame.is_some() {
        *observed.borrow_mut() = Some(prepared.clone());
    }
    if let Some(member) = call.member.filter(|_| !probe) {
        return member_task::call(
            &context,
            key,
            &host,
            &jobs,
            &job,
            &frame,
            prepared,
            member,
            expression_plan.scope,
            None,
        )
        .await;
    }
    if probe {
        host.borrow_mut().store.counters.retained_child_requests += 1;
    }
    let cached = {
        let session = host.borrow();
        if concept {
            session
                .retained_concepts
                .get(&prepared.application)
                .is_some_and(|record| record.value.reusable)
        } else {
            session.retained_selection_reusable(prepared.application)
        }
    };
    let mut module_result = None;
    if !cached {
        host.borrow_mut().store.counters.retained_plan_lookups += 1;
        let existing = jobs.borrow().get(&prepared.application).cloned();
        let child = if let Some(child) = existing {
            child
        } else {
            let depth = job.plan.depth.saturating_add(1);
            let mut session = host.borrow_mut();
            if let Err(mut error) = session.budget(depth, call_at, expression_plan.scope) {
                if concept {
                    error.code = "E_CONCEPT_LIMIT";
                }
                session.store.counters.retained_context_limits += 1;
                let mut value = RetainedValue::failed(session.guard_proofs.closed_recipe(), error);
                value.reusable = false;
                value.execution_complete = false;
                return Output::Value(Rc::new(ValueUse::closed(value)));
            }
            session.store.counters.retained_max_depth =
                session.store.counters.retained_max_depth.max(depth as u64);
            let child = match session.retained_job(
                prepared.application,
                prepared.primary,
                prepared.environment,
                prepared.source,
                prepared.scope,
                depth,
            ) {
                Ok(child) => child,
                Err(error) => return failure(&session, error, true),
            };
            jobs.borrow_mut()
                .insert(prepared.application, child.clone());
            child
        };
        job.call_targets
            .borrow_mut()
            .insert(key.operation, (prepared.application, concept));
        let output = context
            .request(Key {
                effects: false,
                application: prepared.application,
                environment: prepared.environment,
                operation: if concept {
                    Operation::Concept
                } else {
                    Operation::Selection
                },
            })
            .await;
        if !concept {
            let Output::Selection(result) = output.as_ref() else {
                unreachable!()
            };
            module_result = Some(host.borrow_mut().publish_retained_child(
                prepared.application,
                &child.plan,
                result,
                prepared.source,
                prepared.scope,
            ));
        } else if let Output::Value(result) = output.as_ref() {
            // A framework failure may retire a producer before publication.
            if !host
                .borrow()
                .retained_concepts
                .contains_key(&prepared.application)
            {
                return Output::Value(Rc::new(ValueUse {
                    canonical: result.canonical.clone(),
                    dependent: [false; 6],
                }));
            }
        }
    }
    if !concept {
        let mut session = host.borrow_mut();
        let result = if let Some(result) = module_result {
            result
        } else if let Some(error) =
            session.retained_failure(prepared.application, prepared.source, prepared.scope)
        {
            Err(error)
        } else {
            session
                .selected
                .get(&prepared.application)
                .copied()
                .ok_or_else(|| {
                    session.diagnostic(
                        Failure::new("E_INTERNAL", "module call has no completed result"),
                        prepared.source,
                        prepared.scope,
                    )
                })
        };
        if let Some(member) = call.member {
            if result.is_ok() && !session.retained_selection_pending(prepared.application) {
                drop(session);
                return member_task::call(
                    &context,
                    key,
                    &host,
                    &jobs,
                    &job,
                    &frame,
                    prepared,
                    member,
                    expression_plan.scope,
                    Some(call.source),
                )
                .await;
            }
        }
        let recipe = if result.is_err() {
            session.retained_failure_recipe(prepared.application)
        } else {
            let pending = session.retained_selection_pending(prepared.application);
            match session.retained_selection_interface_recipe(
                prepared.application,
                pending,
                prepared.source,
                prepared.scope,
            ) {
                Ok(recipe) => Some(recipe),
                Err(error) => return failure(&session, error, true),
            }
        };
        let permission = recipe
            .map(|recipe| {
                session.retained_support_compose_token(&prepared, recipe, 0, frame.context.token)
            })
            .transpose();
        let permission = match permission {
            Ok(value) => value.map(|(_, dependent)| dependent).unwrap_or(false),
            Err(error) => return failure(&session, error, true),
        };
        let (reusable, complete) = session
            .retained_selections
            .get(&prepared.application)
            .map(|record| (record.reusable, record.execution_complete))
            .unwrap_or((false, false));
        let result = session.retained_support_finish(prepared, result, 0);
        return match result {
            Ok(mut result) => {
                result.stage.contextual_failure |= !reusable;
                result.stage.execution_complete &= complete;
                support_result(&mut session, &frame, result, Some(permission))
            }
            Err(error) => failure(&session, error, true),
        };
    }
    let record = host.borrow().retained_concepts[&prepared.application].clone();
    let mut session = host.borrow_mut();
    if let Some(error) = &record.value.failure {
        let error = if record.failure_at_callsite {
            session.diagnostic(
                Failure::new(error.code, error.message.clone()),
                prepared.source,
                prepared.scope,
            )
        } else {
            error.clone()
        };
        // A support can classify interface failure, but never a reached concept
        // body failure. The selection record identifies that boundary directly.
        if probe
            && session
                .retained_selections
                .get(&prepared.application)
                .is_some_and(|selection| selection.failure_snapshot().is_some())
        {
            let recipe = session
                .retained_failure_recipe(prepared.application)
                .unwrap_or(session.guard_proofs.closed_recipe());
            let outer =
                session.retained_support_compose_token(&prepared, recipe, 0, frame.context.token);
            let outer = match outer {
                Ok((_, value)) => value,
                Err(error) => return failure(&session, error, true),
            };
            let result = session.retained_support_finish(prepared, Err(error), 0);
            return match result {
                Ok(mut result) => {
                    result.stage.contextual_failure |= !record.value.reusable;
                    result.stage.execution_complete &= record.value.execution_complete;
                    support_result(&mut session, &frame, result, Some(outer))
                }
                Err(error) => failure(&session, error, true),
            };
        }
        let mut value = RetainedValue::failed(session.guard_proofs.closed_recipe(), error);
        value.reusable = record.value.reusable;
        value.execution_complete = record.value.execution_complete;
        return Output::Value(Rc::new(ValueUse::closed(value)));
    }
    // The child's obligations are retained once on its canonical record. This
    // caller adds only its own obligation, without copying the child's suffix.
    let mut canonical = RetainedValue {
        value: record.value.value.clone(),
        ty: record.value.ty,
        facets: record.value.facets,
        failure: None,
        zip_failure: None,
        reusable: record.value.reusable,
        execution_complete: record.value.execution_complete,
        obligations: Vec::new(),
    };
    let mut dependent = [false; 6];
    for index in 0..6 {
        let source_recipe = if probe {
            if index == 0 {
                record.value.facets[3]
            } else {
                session.guard_proofs.closed_recipe()
            }
        } else {
            record.value.facets[index]
        };
        match session.retained_support_compose_token(
            &prepared,
            source_recipe,
            0,
            frame.context.token,
        ) {
            Ok((recipe, permission)) => {
                canonical.facets[index] = recipe;
                dependent[index] = permission;
            }
            Err(error) => return failure(&session, error, true),
        }
    }
    if probe {
        let formation = session.retained_support_formation_recipe(&prepared, 0);
        let formation = match formation {
            Ok(recipe) => recipe,
            Err(error) => return failure(&session, error, true),
        };
        canonical.facets[0] = session.guard_proofs.join(canonical.facets[0], formation);
        let current = &mut **session;
        match current
            .uses
            .contains(prepared.formation, frame.context.token, &mut current.store)
        {
            Ok(value) => dependent[0] |= value,
            Err(error) => {
                return failure(
                    current,
                    current.diagnostic(error, prepared.source, prepared.scope),
                    true,
                );
            }
        }
        canonical.value = record.value.value.as_ref().map(|_| Constant::Boolean(true));
        canonical.ty = ValidType::BOOLEAN;
    }
    if canonical.value.is_none() {
        canonical.obligations.push(RetainedObligation {
            stage: CandidateState::GuardRejected,
            source: prepared.source as *const Value as usize,
            scope: prepared.scope,
            environment: frame.environment,
        });
    }
    session.sync_retained_set_metrics();
    Output::Value(Rc::new(ValueUse {
        canonical: Rc::new(canonical),
        dependent,
    }))
}

fn failure(session: &Session<'_>, error: Diagnostic, reusable: bool) -> Output {
    let mut value = RetainedValue::failed(session.guard_proofs.closed_recipe(), error);
    value.reusable = reusable;
    Output::Value(Rc::new(ValueUse::closed(value)))
}

fn support_result<'a>(
    session: &mut Session<'a>,
    frame: &EvaluationFrame<'a>,
    result: SupportResult<'a>,
    outer: Option<bool>,
) -> Output {
    let closed = session.guard_proofs.closed_recipe();
    let dependent = match session.uses.contains(
        result.stage.evidence,
        frame.context.token,
        &mut session.store,
    ) {
        Ok(value) => value,
        Err(error) => {
            return failure(
                session,
                session.diagnostic(error, result.source, result.scope),
                true,
            );
        }
    };
    let markers = std::mem::take(&mut session.guard_proofs.seeds[frame.seed as usize].markers);
    let cause = session.abstract_guard_proof(
        result.stage.evidence,
        &markers,
        &mut crate::intern::map(),
        0,
    );
    session.guard_proofs.seeds[frame.seed as usize].markers = markers;
    let cause = match cause {
        Ok(cause) => session
            .guard_proofs
            .join(cause, result.stage.canonical_cause.unwrap_or(closed)),
        Err(error) => {
            return failure(
                session,
                session.diagnostic(error, result.source, result.scope),
                true,
            );
        }
    };
    let mut value = RetainedValue::pending(closed, ValidType::BOOLEAN);
    value.facets[0] = cause;
    value.reusable = !result.stage.contextual_failure;
    value.execution_complete = result.stage.execution_complete;
    value.obligations = result.stage.obligations;
    value.value = match result.outcome {
        SupportOutcome::True => Some(Constant::Boolean(true)),
        SupportOutcome::False => Some(Constant::Boolean(false)),
        _ => None,
    };
    value.failure = result.stage.failure;
    let mut dependent = [
        dependent || outer.unwrap_or(false),
        false,
        false,
        false,
        false,
        false,
    ];
    if result.outcome == SupportOutcome::Hard {
        value.facets = [closed; 6];
        dependent = [false; 6];
    }
    session.sync_retained_set_metrics();
    Output::Value(Rc::new(ValueUse {
        canonical: Rc::new(value),
        dependent,
    }))
}
