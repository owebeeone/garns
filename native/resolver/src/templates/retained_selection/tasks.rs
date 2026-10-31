//! Retained producer continuations. Ambient Session borrows end before await.
use super::*;

pub(super) fn task<'run, 'a: 'run>(
    context: TaskContext<'run, Key, Output>,
    key: Key,
    host: Rc<RefCell<&'run mut Session<'a>>>,
    jobs: Jobs<'a>,
) -> LocalFuture<'run, Output> {
    host.borrow_mut().store.counters.retained_plan_lookups += 1;
    let job = jobs.borrow()[&key.application].clone();
    let plan = job.plan.clone();
    let frames = job.frames.clone();
    Box::pin(async move {
        match key.operation {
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
                let (phase, expression) = match key.operation {
                    Operation::EntryRequirement => (RequirementPhase::Entry, plan.entry.unwrap()),
                    _ => (RequirementPhase::Fallback, plan.fallback.unwrap()),
                };
                Output::Requirement(host.borrow_mut().retained_requirement_evaluate(
                    plan.primary,
                    key.environment,
                    phase,
                    expression,
                    plan.requirement_scope,
                    plan.at,
                    plan.scope,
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
                let needs_guard = spec.guard.is_some() && !matches!(
                    frames[index].borrow().as_ref().unwrap().outcome,
                    Some(RetainedOutcome::Rejected | RetainedOutcome::Hard)
                );
                if needs_guard {
                    let result = context.request(Key {
                        environment, operation: Operation::Guard(index), ..key
                    }).await;
                    apply_check(&mut host.borrow_mut(), &frames, index, &result);
                }
                let frame = frames[index].borrow_mut().take().unwrap();
                Output::Candidate(
                    host.borrow_mut()
                        .retained_candidate_finish(frame, plan.at, plan.scope, 0)
                        .map(Rc::new),
                )
            }
            Operation::Guard(index) if plan.candidates[index].support.is_some() => {
                support_task::run(context, key, host, jobs, plan, frames, index).await
            }
            operation => {
                let index = match operation {
                    Operation::Formal(index, _)
                    | Operation::Replay(index, _)
                    | Operation::Guard(index) => index,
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
                    Operation::Formal(_, formal) => {
                        Output::Stage(session.retained_candidate_formal(
                            frame,
                            spec.formals[formal],
                            plan.at,
                            plan.scope,
                            0,
                        ))
                    }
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

fn apply_check(session: &mut Session<'_>, frames: &Frames, index: usize, result: &Output) {
    let Output::Check(result) = result else { unreachable!() };
    match result {
        Ok(stage) => session.retained_candidate_apply(
            frames[index].borrow_mut().as_mut().unwrap(), stage.clone(),
        ),
        Err(error) => save_stage_failure(session, frames, index, &Output::Stage(Err(error.clone()))),
    }
}
