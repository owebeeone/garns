//! One positive support guard awaits its child on the existing selection driver.
use super::super::retained_support::{SupportPreparation, SupportResult};
use super::super::retained_support_records::SupportObservation;
use super::*;

pub(super) async fn run<'run, 'a: 'run>(
    context: TaskContext<'run, Key, Output>,
    key: Key,
    host: Rc<RefCell<&'run mut Session<'a>>>,
    jobs: Jobs<'a>,
    plan: Rc<Plan<'a>>,
    frames: Frames,
    index: usize,
) -> Output {
    let spec = &plan.candidates[index];
    let support = spec.support.as_ref().unwrap();
    let prepared = {
        let frame = frames[index].borrow();
        let frame = frame.as_ref().unwrap();
        assert_eq!(
            frame.environment, key.environment,
            "support input is immutable"
        );
        let mut session = host.borrow_mut();
        if !session.retained_expression_available(frame, support.source, spec.scope) {
            return Output::Check(Ok(RetainedStage {
                state: CandidateState::GuardRejected,
                outcome: None,
                evidence: session.uses.closed(),
                failure: None,
                failure_at_callsite: false,
                obligations: Vec::new(),
            }));
        }
        session.store.counters.retained_guards += 1;
        session.store.counters.retained_supports += 1;
        session.retained_support_prepare(
            frame,
            support.primary,
            &support.arguments,
            support.source,
            spec.scope,
            0,
        )
    };
    let prepared = match prepared {
        Ok(SupportPreparation::Complete(result)) => return complete(result, &frames, index),
        Ok(SupportPreparation::Child(prepared)) => prepared,
        Err(error) => return Output::Check(Err(error)),
    };
    host.borrow_mut().store.counters.retained_child_requests += 1;
    let cached = {
        let session = host.borrow();
        if let Some(error) =
            session.retained_failure(prepared.application, prepared.source, prepared.scope)
        {
            Some(Err(error))
        } else if session
            .retained_selections
            .contains_key(&prepared.application)
        {
            Some(Ok(session.selected[&prepared.application]))
        } else {
            None
        }
    };
    let result = if let Some(result) = cached {
        result
    } else {
        host.borrow_mut().store.counters.retained_plan_lookups += 1;
        let existing = jobs.borrow().get(&prepared.application).cloned();
        let child = if let Some(job) = existing {
            job
        } else {
            let result = host.borrow_mut().retained_job(
                prepared.application,
                prepared.primary,
                prepared.environment,
                prepared.source,
                prepared.scope,
            );
            let job = match result {
                Ok(job) => job,
                Err(error) => return Output::Check(Err(error)),
            };
            // Full source preflight admitted an I2 leaf, never another support path.
            assert!(
                job.plan
                    .candidates
                    .iter()
                    .all(|candidate| candidate.support.is_none())
            );
            jobs.borrow_mut().insert(prepared.application, job.clone());
            job
        };
        let result = context
            .request(Key {
                application: prepared.application,
                environment: prepared.environment,
                operation: Operation::Selection,
            })
            .await;
        let Output::Selection(result) = &*result else {
            unreachable!()
        };
        host.borrow_mut().publish_retained_child(
            prepared.application,
            &child.plan,
            result,
            prepared.source,
            prepared.scope,
        )
    };
    let finished = host
        .borrow_mut()
        .retained_support_finish(prepared, result, 0);
    match finished {
        Ok(result) => complete(result, &frames, index),
        Err(error) => Output::Check(Err(error)),
    }
}

fn complete(result: SupportResult<'_>, frames: &Frames, index: usize) -> Output {
    frames[index]
        .borrow_mut()
        .as_mut()
        .unwrap()
        .supports
        .push(SupportObservation::from_result(&result));
    Output::Check(Ok(result.stage))
}
