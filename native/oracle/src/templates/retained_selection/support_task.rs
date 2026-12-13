//! One positive support guard awaits its child on the existing selection driver.
use super::super::retained_support::{
    SupportChild, SupportOutcome, SupportPreparation, SupportResult,
};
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
    let source = {
        let session = host.borrow();
        crate::declarations::references::spine(session.core.grammar(), support.source)
            .ok()
            .flatten()
            .and_then(|reference| {
                reference.steps.iter().rev().find_map(|step| match step {
                    crate::declarations::references::Step::Bracket { at, .. } => Some(*at),
                    _ => None,
                })
            })
            .unwrap_or(support.source)
    };
    let caller = {
        let frame = frames[index].borrow();
        let frame = frame.as_ref().unwrap();
        assert_eq!(
            frame.environment, key.environment,
            "support input is immutable"
        );
        let mut session = host.borrow_mut();
        if !session.retained_expression_available(frame, support.source, spec.scope) {
            return Output::Check(Ok(RetainedStage {
                execution_complete: true,
                state: CandidateState::GuardRejected,
                outcome: None,
                evidence: session.uses.closed(),
                canonical_cause: None,
                failure: None,
                failure_at_callsite: false,
                contextual_failure: false,
                obligations: Vec::new(),
            }));
        }
        session.store.counters.retained_guards += 1;
        session.store.counters.retained_supports += 1;
        super::argument_task::Caller {
            context: frame.context,
            environment: frame.environment,
            seed: frame.seed,
        }
    };
    let signature = request_signature(&context, key, &host, support.primary, caller.environment)
        .await
        .map_err(|error| reanchor(&host.borrow(), error, plan.at, source, spec.scope));
    let job = jobs.borrow()[&key.application].clone();
    // M4: the binder runs a step at a time inside the graph.
    let prepared = match super::argument_task::prepare(
        &context,
        key,
        &host,
        &job,
        caller,
        support.primary,
        signature,
        &support.arguments,
        source,
        spec.scope,
        true,
    )
    .await
    {
        super::argument_task::Prepared::Probe(prepared) => prepared,
        super::argument_task::Prepared::Call(_) => unreachable!("a support guard is a probe"),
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
        } else if session.retained_selection_reusable(prepared.application) {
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
            // Only new expansion consumes contextual depth. Completed cache hits
            // and existing active jobs retain lookup-before-enter semantics.
            let depth = plan.depth.saturating_add(1);
            let budget = host
                .borrow_mut()
                .budget(depth, prepared.source, prepared.scope);
            if let Err(error) = budget {
                let mut session = host.borrow_mut();
                session.store.counters.retained_context_limits += 1;
                return complete(
                    SupportResult {
                        stage: RetainedStage {
                            execution_complete: false,
                            state: CandidateState::GuardRejected,
                            outcome: Some(RetainedOutcome::Hard),
                            evidence: session.uses.closed(),
                            canonical_cause: None,
                            failure: Some(error.clone()),
                            failure_at_callsite: false,
                            contextual_failure: true,
                            obligations: Vec::new(),
                        },
                        child_failure: Some(error),
                        outcome: SupportOutcome::Hard,
                        child: Some(SupportChild {
                            application: prepared.application,
                            primary: prepared.primary,
                            environment: prepared.environment,
                        }),
                        source: prepared.source,
                        scope: prepared.scope,
                        environment: prepared.caller_environment,
                    },
                    &frames,
                    index,
                );
            }
            {
                let mut session = host.borrow_mut();
                session.store.counters.retained_max_depth =
                    session.store.counters.retained_max_depth.max(depth as u64);
            }
            let result = host.borrow_mut().retained_job(
                prepared.application,
                prepared.primary,
                prepared.environment,
                prepared.source,
                prepared.scope,
                depth,
            );
            let job = match result {
                Ok(job) => job,
                Err(error) => return Output::Check(Err(error)),
            };
            // The complete reachable source graph was certified before this run.
            jobs.borrow_mut().insert(prepared.application, job.clone());
            job
        };
        jobs.borrow()[&key.application]
            .call_targets
            .borrow_mut()
            .insert(key.operation, (prepared.application, false));
        let result = context
            .request(Key {
                effects: false,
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
    let (contextual_failure, execution_complete) = host
        .borrow()
        .retained_selections
        .get(&prepared.application)
        .map(|record| (!record.reusable, record.execution_complete))
        .unwrap_or((false, false));
    let finished = host
        .borrow_mut()
        .retained_support_finish(prepared, result, 0);
    match finished {
        Ok(mut result) => {
            result.stage.contextual_failure = contextual_failure;
            result.stage.execution_complete = execution_complete;
            complete(result, &frames, index)
        }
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

/// A signature node shared by several calls anchors errors it raises at its
/// own demand site at each requesting call instead, as the synchronous
/// preparation did. Errors anchored at their own syntax are unchanged.
pub(super) fn reanchor<'a>(
    session: &Session<'a>,
    error: Diagnostic,
    node_at: &'a Value,
    call: &'a Value,
    scope: ScopeId,
) -> Diagnostic {
    if error.source_node == Some(node_at as *const Value as usize) {
        let mut projected =
            session.diagnostic(Failure::new(error.code, error.message.clone()), call, scope);
        projected.related = error.related;
        projected
    } else {
        error
    }
}

/// M3: request a callee's signature as a graph node in its declaration
/// environment, then resume the preparation with it.
pub(super) async fn request_signature<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    primary: SymbolId,
    caller_environment: EnvironmentId,
) -> Answer<SignatureId> {
    let outer = host
        .borrow_mut()
        .declaration_environment(primary, caller_environment);
    let output = context
        .request(Key {
            environment: outer,
            operation: Operation::Signature(primary),
            ..key
        })
        .await;
    let Output::Signature(signature) = output.as_ref() else {
        unreachable!()
    };
    signature.clone()
}
