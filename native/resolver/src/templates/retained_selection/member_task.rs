//! M1: module member values as graph nodes. A member node requests its
//! application's selection, then evaluates the selected body's member alias as
//! a retained expression; nested `F[args].Name` calls request member nodes of
//! the same runtime instead of starting another resolution.
use super::super::retained_candidate::RetainedObligation;
use super::super::retained_support::PreparedSupport;
use super::*;
use garns_values::validity::ValidType;

pub(super) async fn run<'run, 'a: 'run>(
    context: TaskContext<'run, Key, Output>,
    key: Key,
    host: Rc<RefCell<&'run mut Session<'a>>>,
    _jobs: Jobs<'a>,
    job: Rc<Job<'a>>,
    name: u32,
) -> Output {
    if let Some(value) = host.borrow().retained_members.get(&(key.application, name)) {
        return Output::Value(Rc::new(ValueUse {
            canonical: value.clone(),
            dependent: [false; 6],
        }));
    }
    let plan = &job.plan;
    let cached = {
        let session = host.borrow();
        if let Some(error) = session.retained_failure(key.application, plan.at, plan.scope) {
            Some(Err(error))
        } else if session.retained_selection_reusable(key.application) {
            session.selected.get(&key.application).copied().map(Ok)
        } else {
            None
        }
    };
    let selected = if let Some(result) = cached {
        result
    } else {
        let output = context
            .request(Key {
                operation: Operation::Selection,
                ..key
            })
            .await;
        let Output::Selection(result) = output.as_ref() else {
            unreachable!()
        };
        host.borrow_mut().publish_retained_selection(
            key.application,
            plan,
            result,
            plan.at,
            plan.scope,
            !job.external_selection,
        )
    };
    let (selected, environment) = match selected {
        Ok(selected) => selected,
        Err(error) => {
            let mut session = host.borrow_mut();
            let cause = session
                .retained_failure_recipe(key.application)
                .unwrap_or_else(|| session.guard_proofs.closed_recipe());
            let mut value = RetainedValue::failed(cause, error);
            if let Some(record) = session.retained_selections.get(&key.application) {
                value.reusable = record.reusable;
                value.execution_complete = record.execution_complete;
            }
            return finish(&mut session, key, name, value);
        }
    };
    if host.borrow().retained_selection_pending(key.application) {
        // An open selection completes as a semantic pending value; its
        // obligations are the selection record's, never copied per caller.
        let mut session = host.borrow_mut();
        let mut value = RetainedValue::pending(session.guard_proofs.closed_recipe(), ValidType::UNKNOWN);
        let record = session.retained_selections[&key.application].clone();
        value.obligations.extend(record.entry.obligations.iter().cloned());
        value.obligations.extend(record.fallback.obligations.iter().cloned());
        for candidate in &record.candidates {
            value.obligations.extend(candidate.obligations.iter().cloned());
        }
        return finish(&mut session, key, name, value);
    }
    let frame = {
        let mut session = host.borrow_mut();
        let member_name = session.retained_member_names.get(name).clone();
        let Some(member) = session.retained_member_alias(selected, &member_name) else {
            let error = session.diagnostic(
                Failure::new("E_INTERNAL", "certified member alias is missing"),
                plan.at,
                plan.scope,
            );
            let closed = session.guard_proofs.closed_recipe();
            return finish(&mut session, key, name, RetainedValue::failed(closed, error));
        };
        session
            .alias_target(member, plan.at, plan.scope)
            .and_then(|(source, scope)| {
                session.retained_concept_frame(key.application, selected, environment, source, scope)
            })
            .map(|mut frame| {
                let frame_mut = Rc::get_mut(&mut frame).expect("new member frame has one owner");
                frame_mut.expected = None;
                frame_mut.member = true;
                frame
            })
    };
    let value = match frame {
        Ok(frame) => {
            tasks::evaluate(&context, key, &host, &job, EvaluationOwner::Member(name), frame).await
        }
        Err(error) => Rc::new(ValueUse::closed(RetainedValue::failed(
            host.borrow().guard_proofs.closed_recipe(),
            error,
        ))),
    };
    let mut session = host.borrow_mut();
    let mut value = value.canonical.as_ref().clone();
    if value.failure.is_none() {
        // The member's value depends on which body was selected.
        let choice = session.retained_concept_choice_recipe(key.application);
        value.facets[0] = session.guard_proofs.join(choice, value.facets[0]);
    } else {
        // Selected-body failures cross the hard body boundary.
        value.facets = [session.guard_proofs.closed_recipe(); 6];
    }
    finish(&mut session, key, name, value)
}

fn finish(session: &mut Session<'_>, key: Key, name: u32, value: RetainedValue) -> Output {
    let value = Rc::new(value);
    if value.reusable && value.execution_complete {
        session.retained_members.insert((key.application, name), value.clone());
    }
    Output::Value(Rc::new(ValueUse {
        canonical: value,
        dependent: [false; 6],
    }))
}

/// A member call inside a retained expression: create or join the child job
/// in the current runtime, request its member node, and compose the child's
/// value facets into this caller through the existing support composition.
pub(super) async fn call<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    jobs: &Jobs<'a>,
    job: &Rc<Job<'a>>,
    frame: &EvaluationFrame<'a>,
    prepared: PreparedSupport<'a>,
    member: &str,
    scope: ScopeId,
) -> Output {
    let name = host.borrow_mut().retained_member_names.intern(member.to_owned()).0;
    host.borrow_mut().store.counters.retained_member_calls += 1;
    let cached = host
        .borrow()
        .retained_members
        .get(&(prepared.application, name))
        .cloned();
    let value = if let Some(value) = cached {
        value
    } else {
        let existing = jobs.borrow().get(&prepared.application).cloned();
        if existing.is_none() {
            let depth = job.plan.depth.saturating_add(1);
            let mut session = host.borrow_mut();
            if let Err(error) = session.budget(depth, prepared.source, scope) {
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
                Err(error) => {
                    let value = RetainedValue::failed(session.guard_proofs.closed_recipe(), error);
                    return Output::Value(Rc::new(ValueUse::closed(value)));
                }
            };
            jobs.borrow_mut().insert(prepared.application, child);
        }
        job.call_targets
            .borrow_mut()
            .insert(key.operation, (prepared.application, false));
        let output = context
            .request(Key {
                application: prepared.application,
                environment: prepared.environment,
                operation: Operation::Member(name),
            })
            .await;
        let Output::Value(value) = output.as_ref() else {
            unreachable!()
        };
        value.canonical.clone()
    };
    let mut session = host.borrow_mut();
    if value.failure.is_some() {
        // Member reads have the ordinary hard boundary; only supports
        // introduces a rejection permission.
        let mut failed = value.as_ref().clone();
        failed.facets = [session.guard_proofs.closed_recipe(); 6];
        // A shared child selection failure anchored at a caller's demand site
        // is reported at this caller's own site, as the legacy route does.
        if let Some(projected) =
            session.retained_failure(prepared.application, prepared.source, prepared.scope)
        {
            failed.failure = Some(projected);
        }
        return Output::Value(Rc::new(ValueUse::closed(failed)));
    }
    let mut canonical = value.as_ref().clone();
    canonical.obligations = Vec::new();
    let mut dependent = [false; 6];
    for index in 0..6 {
        match session.retained_support_compose_token(
            &prepared,
            value.facets[index],
            0,
            frame.context.token,
        ) {
            Ok((recipe, permission)) => {
                canonical.facets[index] = recipe;
                dependent[index] = permission;
            }
            Err(error) => {
                let value = RetainedValue::failed(session.guard_proofs.closed_recipe(), error);
                return Output::Value(Rc::new(ValueUse::closed(value)));
            }
        }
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
