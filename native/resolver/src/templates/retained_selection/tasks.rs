//! Retained producer continuations. Ambient Session borrows end before await.
use super::*;

pub(super) fn task<'run, 'a: 'run>(
    context: TaskContext<'run, Key, Output>,
    key: Key,
    host: Rc<RefCell<&'run mut Session<'a>>>,
    jobs: Jobs<'a>,
) -> LocalFuture<'run, Output> {
    if let Operation::Source(source) = key.operation {
        return Box::pin(async move { source_task::run(context, key, host, jobs, source).await });
    }
    host.borrow_mut().store.counters.retained_plan_lookups += 1;
    let job = jobs.borrow()[&key.application].clone();
    let plan = job.plan.clone();
    let frames = job.frames.clone();
    Box::pin(async move {
        match key.operation {
            Operation::Concept => completion::concept_task(context, key, host, jobs, job).await,
            Operation::Member(name, _) => {
                member_task::run(context, key, host, jobs, job, name).await
            }
            Operation::Slot(formal) => {
                if host.borrow().source_active {
                    let site = host.borrow_mut().source_site(plan.at, plan.scope);
                    host.borrow_mut().store.counters.retained_slot_nodes += 1;
                    return Output::Slot(
                        source_signature::slot(&context, key, &host, formal, site, plan.depth + 1)
                            .await,
                    );
                }
                // The shared slot algorithm; its constraint is a bounded lookup
                // for admitted forms and otherwise a visible legacy resolution.
                let mut session = host.borrow_mut();
                session.store.counters.retained_slot_nodes += 1;
                Output::Slot(session.slot_for(
                    formal,
                    key.environment,
                    plan.at,
                    plan.scope,
                    plan.depth,
                ))
            }
            Operation::Signature(primary) => {
                if host.borrow().source_active {
                    let site = host.borrow_mut().source_site(plan.at, plan.scope);
                    return Output::Signature(
                        source_signature::signature(
                            &context,
                            key,
                            &host,
                            primary,
                            site,
                            plan.depth + 1,
                        )
                        .await,
                    );
                }
                let mut session = host.borrow_mut();
                session.store.counters.retained_signature_nodes += 1;
                Output::Signature(session.signature_node(
                    primary,
                    key.environment,
                    plan.at,
                    plan.scope,
                    plan.depth,
                ))
            }
            Operation::Expression(owner, expression) => {
                value_task::run(context, key, host, jobs, job, owner, expression).await
            }
            Operation::Call(owner, expression, index) => {
                call_task::run(context, key, host, jobs, job, owner, expression, index).await
            }
            Operation::Selection => {
                let mut work = {
                    let session = host.borrow();
                    SelectionWork {
                        candidates: Vec::new(),
                        entry: session.retained_requirement_unreached(
                            plan.primary,
                            plan.environment,
                            RequirementPhase::Entry,
                            plan.entry,
                        ),
                        fallback: session.retained_requirement_unreached(
                            plan.primary,
                            plan.environment,
                            RequirementPhase::Fallback,
                            plan.fallback,
                        ),
                        ranking: None,
                    }
                };
                // As in legacy selection, unresolved actuals cannot determine
                // any candidate or body. Complete this immutable context as open.
                if host.borrow().store.contains_dependent(plan.actual) {
                    return Output::Selection(Ok(work));
                }
                if plan.entry.is_some() {
                    let result = context
                        .request(Key {
                            operation: Operation::EntryRequirement,
                            ..key
                        })
                        .await;
                    let Output::Requirement(result) = &*result else {
                        unreachable!()
                    };
                    match result {
                        Ok(record) => work.entry = record.clone(),
                        Err(error) => return Output::Selection(Err(error.clone())),
                    }
                    if matches!(
                        work.entry.outcome,
                        RequirementOutcome::False | RequirementOutcome::Failure
                    ) {
                        return Output::Selection(Ok(work));
                    }
                }
                // All candidate producers exist before awaiting any outcome. LIFO
                // completion does not change registration-order error selection.
                let results = context
                    .request_all((0..plan.candidates.len()).map(|index| Key {
                        operation: Operation::Candidate(index),
                        ..key
                    }))
                    .await;
                work.candidates.reserve(results.len());
                for result in results {
                    let Output::Candidate(result) = &*result else {
                        unreachable!()
                    };
                    match result {
                        Ok(candidate) => work.candidates.push(candidate.clone()),
                        Err(error) => return Output::Selection(Err(error.clone())),
                    }
                }
                if work
                    .candidates
                    .iter()
                    .any(|c| c.outcome == RetainedOutcome::Hard)
                {
                    return Output::Selection(Ok(work));
                }
                // Ranking consumes declared patterns; captured values are already
                // retained and need not be copied into a second ranking payload.
                let potential = plan
                    .candidates
                    .iter()
                    .zip(&work.candidates)
                    .filter(|(_, result)| {
                        matches!(
                            result.outcome,
                            RetainedOutcome::Viable | RetainedOutcome::Pending
                        )
                    })
                    .map(|(candidate, _)| (candidate.candidate, crate::intern::map()))
                    .collect();
                let ranked = host.borrow_mut().store.rank(potential);
                let ranking = match ranked {
                    Ok(ranking) => ranking,
                    Err(error) => {
                        return Output::Selection(Err(host
                            .borrow()
                            .diagnostic(error, plan.at, plan.scope)));
                    }
                };
                let needs_fallback = matches!(ranking, Selection::None) && !plan.declaration_only;
                work.ranking = Some(Rc::new(ranking));
                if needs_fallback && plan.fallback.is_some() {
                    let result = context
                        .request(Key {
                            operation: Operation::FallbackRequirement,
                            ..key
                        })
                        .await;
                    let Output::Requirement(result) = &*result else {
                        unreachable!()
                    };
                    match result {
                        Ok(record) => work.fallback = record.clone(),
                        Err(error) => return Output::Selection(Err(error.clone())),
                    }
                }
                Output::Selection(Ok(work))
            }
            Operation::EntryRequirement | Operation::FallbackRequirement => {
                let (phase, owner, expression) = match key.operation {
                    Operation::EntryRequirement => (
                        RequirementPhase::Entry,
                        EvaluationOwner::Entry,
                        plan.entry.unwrap(),
                    ),
                    _ => (
                        RequirementPhase::Fallback,
                        EvaluationOwner::Fallback,
                        plan.fallback.unwrap(),
                    ),
                };
                let frame = {
                    let mut session = host.borrow_mut();
                    match phase {
                        RequirementPhase::Entry => {
                            session.store.counters.retained_entry_requirements += 1
                        }
                        RequirementPhase::Fallback => {
                            session.store.counters.retained_fallback_requirements += 1
                        }
                    }
                    session.retained_evaluation_frame(
                        key.environment,
                        expression,
                        plan.requirement_scope,
                        Some(garns_values::ConstantType::BOOLEAN),
                    )
                };
                let value = evaluate(&context, key, &host, &job, owner, frame).await;
                plan.selection_reusable
                    .set(plan.selection_reusable.get() && value.reusable);
                plan.selection_complete
                    .set(plan.selection_complete.get() && value.execution_complete);
                Output::Requirement(host.borrow_mut().retained_requirement_from_value(
                    plan.primary,
                    key.environment,
                    phase,
                    expression,
                    plan.requirement_scope,
                    plan.at,
                    plan.scope,
                    &value,
                ))
            }
            Operation::Candidate(index) => {
                let spec = &plan.candidates[index];
                let started = host.borrow_mut().start_retained_candidate(&plan, index);
                let frame = match started {
                    Ok(frame) => frame,
                    Err(error) => return Output::Candidate(Err(error)),
                };
                let replay_count = frame.matching.deferred.len();
                *frames[index].borrow_mut() = Some(frame);
                // Defaults are ordered dependencies. A soft earlier failure does
                // not cancel a later independent required default.
                for formal in 0..spec.formals.len() {
                    let environment = frames[index].borrow().as_ref().unwrap().environment;
                    let result = context
                        .request(Key {
                            environment,
                            operation: Operation::Formal(index, formal),
                            ..key
                        })
                        .await;
                    save_stage_failure(&mut host.borrow_mut(), &frames, index, &result);
                }
                let environment = frames[index].borrow().as_ref().unwrap().environment;
                let checks = (0..replay_count)
                    .map(|check| Key {
                        environment,
                        operation: Operation::Replay(index, check),
                        ..key
                    })
                    .collect::<Vec<_>>();
                // All required replays are requested before suspension and reduced
                // in authored order. A guard is conditional on surviving them.
                let results = context.request_all(checks).await;
                for result in results {
                    apply_check(&mut host.borrow_mut(), &frames, index, &result);
                }
                let needs_guard = spec.guard.is_some()
                    && !matches!(
                        frames[index].borrow().as_ref().unwrap().outcome,
                        Some(RetainedOutcome::Rejected | RetainedOutcome::Hard)
                    );
                if needs_guard {
                    let result = context
                        .request(Key {
                            environment,
                            operation: Operation::Guard(index),
                            ..key
                        })
                        .await;
                    apply_check(&mut host.borrow_mut(), &frames, index, &result);
                }
                let frame = frames[index].borrow_mut().take().unwrap();
                Output::Candidate(
                    host.borrow_mut()
                        .retained_candidate_finish(frame, plan.at, plan.scope, 0)
                        .map(Rc::new),
                )
            }
            Operation::Guard(index)
                if plan.candidates[index].support.is_some() && !host.borrow().source_active =>
            {
                support_task::run(context, key, host, jobs, plan, frames, index).await
            }
            Operation::Guard(index) => {
                let spec = &plan.candidates[index];
                let source = spec.guard.unwrap();
                let frame = {
                    let candidate = frames[index].borrow();
                    let candidate = candidate.as_ref().unwrap();
                    host.borrow_mut().store.counters.retained_guards += 1;
                    Rc::new(EvaluationFrame {
                        environment: candidate.environment,
                        context: candidate.context,
                        seed: candidate.seed,
                        source,
                        scope: spec.scope,
                        expected: Some(garns_values::ConstantType::BOOLEAN),
                        root_expr: None,
                        member: false,
                        value: false,
                    })
                };
                let value = evaluate(
                    &context,
                    key,
                    &host,
                    &job,
                    EvaluationOwner::Candidate(index),
                    frame,
                )
                .await;
                Output::Check(host.borrow_mut().retained_candidate_from_value(
                    frames[index].borrow().as_ref().unwrap(),
                    &value,
                    source,
                    spec.scope,
                ))
            }
            Operation::Formal(index, formal) => {
                let formal = plan.candidates[index].formals[formal];
                let environment = {
                    let mut frame = frames[index].borrow_mut();
                    let frame = frame.as_mut().unwrap();
                    assert_eq!(
                        frame.environment, key.environment,
                        "stage input is immutable"
                    );
                    if !host
                        .borrow_mut()
                        .retained_candidate_formal_needed(frame, formal)
                    {
                        return Output::Stage(Ok(()));
                    }
                    frame.environment
                };
                // Request the slot through the graph, then resume the admission
                // leaf with it. No frame or session borrow lives across the await.
                let slot = context
                    .request(Key {
                        environment,
                        operation: Operation::Slot(formal),
                        ..key
                    })
                    .await;
                let Output::Slot(slot) = slot.as_ref() else {
                    unreachable!()
                };
                let default = if host.borrow().source_active && slot.is_ok() {
                    let f = frames[index].borrow();
                    let f = f.as_ref().unwrap();
                    let s = host.borrow();
                    if !f.captures.contains_key(&formal) {
                        let crate::declarations::model::Entity::Formal(v) =
                            &s.core.symbol(formal).entity
                        else {
                            unreachable!()
                        };
                        v.default
                            .map(|node| (node, v.constraint_scope, f.environment, f.context))
                    } else {
                        None
                    }
                } else {
                    None
                };
                let formed = if let Some((node, scope, env, uc)) = default {
                    let expected = host
                        .borrow_mut()
                        .retained_value_slot(slot.as_ref().unwrap())
                        .flatten();
                    let site = host.borrow_mut().source_site(node, scope);
                    Some(
                        source_uses::request(
                            &context,
                            key,
                            &host,
                            source_uses::UseOp::Form(site, expected),
                            env,
                            uc,
                            plan.depth + 1,
                        )
                        .await,
                    )
                } else {
                    None
                };
                let mut frame = frames[index].borrow_mut();
                let frame = frame.as_mut().unwrap();
                Output::Stage(host.borrow_mut().retained_candidate_formal_formed(
                    frame,
                    formal,
                    slot.clone(),
                    formed,
                    plan.at,
                    plan.scope,
                    0,
                ))
            }
            Operation::Replay(index, check) if host.borrow().source_active => {
                let (pattern, environment, uc) = {
                    let f = frames[index].borrow();
                    let f = f.as_ref().unwrap();
                    (f.matching.deferred[check].0, f.environment, f.context)
                };
                let site = host.borrow_mut().source_site(plan.at, plan.scope);
                let result = source_uses::request(
                    &context,
                    key,
                    &host,
                    source_uses::UseOp::Replay(pattern, site),
                    environment,
                    uc,
                    plan.depth + 1,
                )
                .await;
                let mut frame = frames[index].borrow_mut();
                let frame = frame.as_mut().unwrap();
                Output::Check(
                    host.borrow_mut()
                        .retained_replay_stage(frame, check, result, plan.at, plan.scope),
                )
            }
            operation => {
                let index = match operation {
                    Operation::Replay(index, _) | Operation::Guard(index) => index,
                    _ => unreachable!(),
                };
                let mut frame = frames[index].borrow_mut();
                let frame = frame.as_mut().unwrap();
                assert_eq!(
                    frame.environment, key.environment,
                    "stage input is immutable"
                );
                let mut session = host.borrow_mut();
                let spec = &plan.candidates[index];
                match operation {
                    Operation::Replay(_, check) => Output::Check(session.retained_candidate_check(
                        frame,
                        Some(check),
                        None,
                        plan.at,
                        plan.scope,
                    )),
                    Operation::Guard(_) => Output::Check(session.retained_candidate_check(
                        frame,
                        None,
                        Some((spec.guard.unwrap(), spec.scope)),
                        plan.at,
                        plan.scope,
                    )),
                    _ => unreachable!(),
                }
            }
        }
    })
}

pub(super) async fn evaluate<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    job: &Rc<Job<'a>>,
    owner: EvaluationOwner,
    mut frame: Rc<EvaluationFrame<'a>>,
) -> Rc<ValueUse> {
    let expression = {
        let mut session = host.borrow_mut();
        let plan = if matches!(owner, EvaluationOwner::Member(_, true)) {
            Ok(Some(
                session
                    .retained_expression_plans
                    .member_probe(frame.source, frame.scope),
            ))
        } else if frame.member {
            session.retained_member_plan(frame.source, frame.scope, frame.environment)
        } else if frame.value {
            session.retained_expression_plan(frame.source, frame.scope, frame.environment, false)
        } else {
            session.retained_expression_plan(frame.source, frame.scope, frame.environment, true)
        };
        match plan {
            Ok(Some(expression)) => expression,
            result => {
                let error = match result {
                    Err(error) => error,
                    _ => session.diagnostic(
                        Failure::new(
                            "E_CONSTANT_UNSUPPORTED",
                            "retained condition was not admitted",
                        ),
                        frame.source,
                        frame.scope,
                    ),
                };
                return Rc::new(ValueUse::closed(RetainedValue::failed(
                    session.guard_proofs.closed_recipe(),
                    error,
                )));
            }
        }
    };
    Rc::get_mut(&mut frame)
        .expect("new evaluation frame has one owner")
        .root_expr = Some(expression);
    let environment = frame.environment;
    job.evaluations.borrow_mut().insert(owner, frame);
    let result = context
        .request(Key {
            environment,
            operation: Operation::Expression(owner, expression),
            ..key
        })
        .await;
    let Output::Value(value) = result.as_ref() else {
        unreachable!()
    };
    value.clone()
}

fn apply_check(session: &mut Session<'_>, frames: &Frames, index: usize, result: &Output) {
    let Output::Check(result) = result else {
        unreachable!()
    };
    match result {
        Ok(stage) => session
            .retained_candidate_apply(frames[index].borrow_mut().as_mut().unwrap(), stage.clone()),
        Err(error) => {
            save_stage_failure(session, frames, index, &Output::Stage(Err(error.clone())))
        }
    }
}
